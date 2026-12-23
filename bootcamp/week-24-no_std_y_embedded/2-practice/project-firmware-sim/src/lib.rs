//! Proyecto: Núcleo de un firmware, sin heap y probado sin hardware
//!
//! Una interrupción deja eventos en una cola. El bucle principal los procesa y
//! enciende una alarma si la media de las últimas muestras supera un umbral.
#![no_std]

use heapless::Deque;
use heapless::spsc::Queue;

/// Eventos que producen las interrupciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Una muestra del conversor analógico, de 12 bits.
    Sample(u16),
    /// Se pulsó el botón de silenciar.
    ButtonPressed,
}

/// Salida digital. Es una versión mínima de `OutputPin`, de `embedded-hal`.
///
/// En el equipo real la implementa el HAL; en los tests, una imitación.
pub trait OutputPin {
    /// Pone la salida a nivel alto.
    fn set_high(&mut self);
    /// Pone la salida a nivel bajo.
    fn set_low(&mut self);
}

/// Muestras que se promedian.
pub const WINDOW: usize = 4;

/// Las últimas [`WINDOW`] muestras.
#[derive(Debug, Default)]
pub struct SampleWindow {
    samples: Deque<u16, WINDOW>,
}

impl SampleWindow {
    /// Añade una muestra. Si no cabe, descarta la más antigua.
    ///
    /// Solo cuentan los 12 bits bajos: el conversor no usa los demás.
    pub fn add(&mut self, sample: u16) {
        todo!("Aplica la máscara y haz sitio si hace falta")
    }

    /// Media con dos decimales en punto fijo: 12,34 es `1234`.
    ///
    /// Muchos microcontroladores no tienen unidad de coma flotante.
    pub fn average_x100(&self) -> Option<u32> {
        todo!("Calcula en u32: la suma de varias muestras no cabe en u16")
    }

    /// Olvida todas las muestras.
    pub fn clear(&mut self) {
        self.samples.clear();
    }
}

/// Estado del firmware. Funciona con cualquier salida digital.
pub struct Firmware<P> {
    // Queue<T, N> guarda N - 1 elementos: aquí, 8
    queue: Queue<Event, 9>,
    window: SampleWindow,
    alarm: P,
    threshold: u16,
}

impl<P: OutputPin> Firmware<P> {
    /// La alarma suena si la media es **mayor** que `threshold`.
    pub fn new(alarm: P, threshold: u16) -> Self {
        Firmware {
            queue: Queue::new(),
            window: SampleWindow::default(),
            alarm,
            threshold,
        }
    }

    /// Lo que haría la interrupción: encolar y salir cuanto antes.
    ///
    /// Si la cola está llena, devuelve el evento.
    pub fn on_interrupt(&mut self, event: Event) -> Result<(), Event> {
        todo!("Encola el evento")
    }

    /// Una vuelta del bucle principal: procesa todos los eventos pendientes.
    ///
    /// Devuelve cuántos procesó.
    pub fn run_pending(&mut self) -> usize {
        todo!("Saca eventos hasta vaciar la cola y pasa cada uno a handle")
    }

    /// Procesa un evento.
    fn handle(&mut self, event: Event) {
        match event {
            Event::Sample(_) => todo!("Añade la muestra y actualiza la alarma"),
            Event::ButtonPressed => todo!("Apaga la alarma y olvida las muestras"),
        }
    }
}

// Una librería no define `#[panic_handler]`: lo hace una sola vez el binario.

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    /// Imitación de un pin: anota su nivel donde el test puede verlo.
    struct FakePin<'a>(&'a Cell<bool>);

    impl OutputPin for FakePin<'_> {
        fn set_high(&mut self) {
            self.0.set(true);
        }
        fn set_low(&mut self) {
            self.0.set(false);
        }
    }

    #[test]
    fn window_keeps_the_newest() {
        let mut window = SampleWindow::default();
        assert_eq!(window.average_x100(), None);
        for sample in [1000, 1, 2, 3, 5] {
            window.add(sample);
        }
        // El 1000 ya no cuenta: (1 + 2 + 3 + 5) / 4 = 2,75
        assert_eq!(window.average_x100(), Some(275));
    }

    #[test]
    fn window_uses_12_bits() {
        let mut window = SampleWindow::default();
        window.add(0xF00A);
        assert_eq!(window.average_x100(), Some(1000));
    }

    #[test]
    fn full_queue_returns_the_event() {
        let level = Cell::new(false);
        let mut firmware = Firmware::new(FakePin(&level), 100);
        for _ in 0..8 {
            assert_eq!(firmware.on_interrupt(Event::Sample(1)), Ok(()));
        }
        let extra = Event::ButtonPressed;
        assert_eq!(firmware.on_interrupt(extra), Err(extra));
        assert_eq!(firmware.run_pending(), 8);
        assert_eq!(firmware.on_interrupt(extra), Ok(()));
    }

    #[test]
    fn alarm_follows_the_average() {
        let level = Cell::new(false);
        let mut firmware = Firmware::new(FakePin(&level), 100);

        firmware.on_interrupt(Event::Sample(100)).unwrap();
        assert!(!level.get(), "la interrupción no debe procesar nada");
        firmware.run_pending();
        assert!(!level.get(), "100 no es mayor que 100");

        firmware.on_interrupt(Event::Sample(101)).unwrap();
        firmware.run_pending();
        assert!(level.get(), "la media es 100,5");

        firmware.on_interrupt(Event::Sample(0)).unwrap();
        firmware.run_pending();
        assert!(!level.get());
    }

    #[test]
    fn button_silences_and_starts_over() {
        let level = Cell::new(false);
        let mut firmware = Firmware::new(FakePin(&level), 100);
        firmware.on_interrupt(Event::Sample(4000)).unwrap();
        firmware.run_pending();
        assert!(level.get());

        firmware.on_interrupt(Event::ButtonPressed).unwrap();
        firmware.on_interrupt(Event::Sample(50)).unwrap();
        assert_eq!(firmware.run_pending(), 2);
        assert!(!level.get(), "la muestra de 4000 ya no debe contar");
    }
}
