use pyo3::class::gc::{PyTraverseError, PyVisit};
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};

#[gen_stub_pyclass]
/// Dump composed content with automatic line wrapping enabled.
///
/// Overrides the enclosing wrapping mode and restores it afterward. Regions
/// may nest, including NoBreakRegion. Contexts and joins must stay inside the
/// region; target switching and finalization inside it are forbidden. Errors
/// permanently fail the dumper without undoing output already written.
#[pyclass(module = "dumpany")]
pub struct AutoWrapRegion {
    pub(crate) content: Option<Py<PyAny>>,
}

#[gen_stub_pymethods]
#[pymethods]
impl AutoWrapRegion {
    /// Create an automatically wrapped region.
    ///
    /// :param content: Any value accepted by Dumper.dump(), including iterators.
    ///     Consumed only when dumped; iterators and callbacks run once.
    #[new]
    fn new(content: Py<PyAny>) -> Self {
        Self {
            content: Some(content),
        }
    }
}

#[pymethods]
impl AutoWrapRegion {
    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        if let Some(content) = &self.content {
            visit.call(content)?;
        }
        Ok(())
    }

    fn __clear__(&mut self) {
        self.content = None;
    }
}
