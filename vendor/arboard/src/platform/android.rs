//! Android clipboard operations are performed by the foreground Activity.
use crate::{Error, ImageData};
use serde_json::{Value, json};
use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};
fn call(operation: &str, args: Value) -> Result<Value, Error> {
	polymath_android_platform::request(operation, args)
		.map_err(|description| Error::Unknown { description })
}
pub(crate) struct Clipboard;
impl Clipboard {
	pub(crate) fn new() -> Result<Self, Error> {
		Ok(Self)
	}
}
pub(crate) struct Get<'a> {
	_clipboard: &'a mut Clipboard,
}
impl<'a> Get<'a> {
	pub(crate) fn new(c: &'a mut Clipboard) -> Self {
		Self { _clipboard: c }
	}
	pub(crate) fn text(self) -> Result<String, Error> {
		call("clipboard.get", json!({"format":"text"}))?
			.as_str()
			.map(str::to_owned)
			.ok_or(Error::ContentNotAvailable)
	}
	pub(crate) fn html(self) -> Result<String, Error> {
		call("clipboard.get", json!({"format":"html"}))?
			.as_str()
			.map(str::to_owned)
			.ok_or(Error::ContentNotAvailable)
	}
	pub(crate) fn file_list(self) -> Result<Vec<PathBuf>, Error> {
		Err(Error::ContentNotAvailable)
	}
	pub(crate) fn image(self) -> Result<ImageData<'static>, Error> {
		Err(Error::ContentNotAvailable)
	}
}
pub(crate) struct Set<'a> {
	_clipboard: &'a mut Clipboard,
}
impl<'a> Set<'a> {
	pub(crate) fn new(c: &'a mut Clipboard) -> Self {
		Self { _clipboard: c }
	}
	pub(crate) fn text(self, text: Cow<'_, str>) -> Result<(), Error> {
		call("clipboard.set", json!({"text":text})).map(|_| ())
	}
	pub(crate) fn html(self, html: Cow<'_, str>, alt: Option<Cow<'_, str>>) -> Result<(), Error> {
		call("clipboard.set", json!({"text":alt.unwrap_or_default(),"html":html})).map(|_| ())
	}
	pub(crate) fn file_list(self, _: &[impl AsRef<Path>]) -> Result<(), Error> {
		Err(Error::ClipboardNotSupported)
	}
	pub(crate) fn image(self, _: ImageData<'_>) -> Result<(), Error> {
		Err(Error::ClipboardNotSupported)
	}
}
pub(crate) struct Clear<'a> {
	_clipboard: &'a mut Clipboard,
}
impl<'a> Clear<'a> {
	pub(crate) fn new(c: &'a mut Clipboard) -> Self {
		Self { _clipboard: c }
	}
	pub(crate) fn clear(self) -> Result<(), Error> {
		call("clipboard.clear", json!({})).map(|_| ())
	}
}
