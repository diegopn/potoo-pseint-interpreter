use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{self, Cursor};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use potoo_pseint_interpreter::{Host, Step, run_with_host};

static TRACK_ALLOCATIONS: AtomicBool = AtomicBool::new(false);
static ALLOCATION_COUNT: AtomicUsize = AtomicUsize::new(0);
static TRACKING_LOCK: Mutex<()> = Mutex::new(());

struct CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACK_ALLOCATIONS.load(Ordering::Relaxed) {
            ALLOCATION_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if TRACK_ALLOCATIONS.load(Ordering::Relaxed) {
            ALLOCATION_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if TRACK_ALLOCATIONS.load(Ordering::Relaxed) {
            ALLOCATION_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

#[test]
fn highlighting_does_not_allocate_a_character_vector_for_whitespace() {
    let _guard = TRACKING_LOCK.lock().unwrap();
    let source = format!("{}Si", " ".repeat(200_000));
    ALLOCATION_COUNT.store(0, Ordering::Relaxed);
    TRACK_ALLOCATIONS.store(true, Ordering::Relaxed);
    let tokens = potoo_pseint_interpreter::editor_tokens(&source, &|| false);
    TRACK_ALLOCATIONS.store(false, Ordering::Relaxed);
    assert_eq!(tokens.unwrap().len(), 1);
    let allocations = ALLOCATION_COUNT.load(Ordering::Relaxed);
    assert!(
        allocations < 10,
        "highlighting allocated {allocations} times"
    );
}

struct CallbackHost {
    events: bool,
    callbacks: usize,
}

impl Host for CallbackHost {
    fn line_events_enabled(&self) -> bool {
        self.events
    }

    fn on_line(&mut self, _step: &Step<'_>) -> io::Result<()> {
        self.callbacks += 1;
        Ok(())
    }
}

const SOURCE: &str = "Algoritmo Eventos\nDefinir contador Como Entero\ncontador <- 0\nMientras contador < 1000 Hacer\ncontador <- contador + 1\nFin Mientras\nFinAlgoritmo";

fn run_and_count(events: bool) -> (usize, usize) {
    let mut input = Cursor::new(Vec::<u8>::new());
    let mut output = io::sink();
    let mut host = CallbackHost {
        events,
        callbacks: 0,
    };
    ALLOCATION_COUNT.store(0, Ordering::Relaxed);
    TRACK_ALLOCATIONS.store(true, Ordering::Relaxed);
    let result = run_with_host(SOURCE, &mut input, &mut output, &mut host);
    TRACK_ALLOCATIONS.store(false, Ordering::Relaxed);
    result.unwrap();
    (ALLOCATION_COUNT.load(Ordering::Relaxed), host.callbacks)
}

#[test]
fn line_events_do_not_allocate_variable_lists_unless_the_host_requests_them() {
    let _guard = TRACKING_LOCK.lock().unwrap();
    let (without_events, no_callbacks) = run_and_count(false);
    let (with_events, callbacks) = run_and_count(true);

    assert_eq!(no_callbacks, 0);
    assert!(callbacks > 1_000);
    let extra_allocations = with_events.saturating_sub(without_events);
    assert!(
        extra_allocations < callbacks / 2,
        "{callbacks} uninspected line events added {extra_allocations} allocations"
    );
}

#[test]
fn inspecting_one_element_does_not_copy_a_populated_array() {
    struct Inspector {
        allocations: Option<usize>,
    }

    impl Host for Inspector {
        fn on_line(&mut self, step: &Step<'_>) -> io::Result<()> {
            if step.line == 6 {
                ALLOCATION_COUNT.store(0, Ordering::Relaxed);
                TRACK_ALLOCATIONS.store(true, Ordering::Relaxed);
                let element = step.variable("valores", Some(&[1234]));
                TRACK_ALLOCATIONS.store(false, Ordering::Relaxed);
                self.allocations = Some(ALLOCATION_COUNT.load(Ordering::Relaxed));
                assert_eq!(element.unwrap().value.as_deref(), Some("1234"));
            }
            Ok(())
        }
    }

    let _guard = TRACKING_LOCK.lock().unwrap();
    let source = "Algoritmo Demo\nDimension valores[20000]\nPara i <- 1 Hasta 20000 Hacer\nvalores[i] <- i\nFinPara\nEscribir valores[1234]\nFinAlgoritmo";
    let mut host = Inspector { allocations: None };
    run_with_host(source, &mut Cursor::new([]), &mut io::sink(), &mut host).unwrap();
    let allocations = host.allocations.expect("inspection callback");
    assert!(
        allocations < 32,
        "single element lookup used {allocations} allocations"
    );
}

#[test]
fn inspecting_many_statements_reuses_lexer_tokens() {
    let _guard = TRACKING_LOCK.lock().unwrap();
    let source = format!(
        "Algoritmo prueba\n {}\nFinAlgoritmo",
        "Escribir 1; ".repeat(3_000)
    );
    ALLOCATION_COUNT.store(0, Ordering::Relaxed);
    TRACK_ALLOCATIONS.store(true, Ordering::Relaxed);
    let info = potoo_pseint_interpreter::source_info(&source, 2);
    TRACK_ALLOCATIONS.store(false, Ordering::Relaxed);
    assert_eq!(info.unwrap().name.as_deref(), Some("escribir"));
    let allocations = ALLOCATION_COUNT.load(Ordering::Relaxed);
    assert!(
        allocations < 100_000,
        "inspection allocated {allocations} times"
    );
}
