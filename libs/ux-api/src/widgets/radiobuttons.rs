use crate::minigfx::*;
use crate::widgets::*;

#[derive(Debug)]
pub struct RadioButtons {
    pub items: ScrollableList,
    pub action_conn: xous::CID,
    pub action_opcode: u32,
    pub action_payload: RadioButtonPayload, // the current "radio button" selection
}
impl RadioButtons {
    pub fn new(action_conn: xous::CID, action_opcode: u32) -> Self {
        let mut sl = ScrollableList::default();
        sl.set_margin(Point::new(12, 0));
        let br = sl.pane().br();
        let row_height = sl.row_height();
        // stop the list short of the button bar, or the last row draws under the labels
        sl.pane_size(Rectangle::new(
            Point::new(0, row_height as isize + 2),
            Point::new(br.x, br.y - crate::widgets::LABEL_BAR_H),
        ));
        RadioButtons { items: sl, action_conn, action_opcode, action_payload: RadioButtonPayload::new("") }
    }

    pub fn add_item(&mut self, new_item: ItemName) {
        if self.action_payload.as_str().len() == 0 {
            // default to the first item added
            self.action_payload = RadioButtonPayload::new(new_item.as_str());
        }
        self.items.add_item(0, new_item.as_str());
    }

    pub fn clear_items(&mut self) {
        self.items.clear();
        self.action_payload.clear();
    }
}

use crate::widgets::ActionApi;
impl ActionApi for RadioButtons {
    fn height(&self, _glyph_height: isize, _margin: isize, _modal: &Modal) -> isize {
        (self.items.len() * self.items.row_height()) as isize
    }

    fn redraw(&self, at_height: isize, modal: &Modal) {
        self.items.draw(at_height);
        // Every other screen says what the three buttons do; a modal used to be the one
        // place they were guesswork - including the LEFT button, which until recently did
        // nothing here at all.
        let screen = Point::new(modal.canvas_width, crate::minigfx::op::HEIGHT);
        crate::widgets::button_labels(
            &self.items.gfx, screen, modal.style, Some("back"), None, Some("select"),
        );
    }

    fn set_action_opcode(&mut self, op: u32) { self.action_opcode = op }

    fn key_action(&mut self, k: char) -> Option<ValidatorErr> {
        log::trace!("key_action: {}", k);
        match k {
            '→' => {
                // ignore: we have only one column
            }
            '←' => {
                // Back out without answering. There is always a way to close this modal by
                // picking something, but no way to decline, and a question you cannot decline
                // is one you have to answer to get on with anything else. An empty payload is
                // the signal: no item is ever named "", and every caller already treats a
                // non-Ok result as "the user did not choose, abandon the operation".
                self.action_payload = RadioButtonPayload::new("");

                self.items.gfx.release_modal().unwrap();
                xous::yield_slice();

                let buf = xous_ipc::Buffer::into_buf(self.action_payload.clone())
                    .expect("couldn't convert message to payload");
                buf.send(self.action_conn, self.action_opcode)
                    .map(|_| ())
                    .expect("couldn't send action message");
                return None;
            }
            '↑' | '↓' => {
                self.items.key_action(k);
            }
            '∴' | '\u{d}' | '🔥' => {
                self.action_payload = RadioButtonPayload::new(self.items.get_selected());

                self.items.gfx.release_modal().unwrap();
                xous::yield_slice();

                let buf = xous_ipc::Buffer::into_buf(self.action_payload.clone())
                    .expect("couldn't convert message to payload");
                buf.send(self.action_conn, self.action_opcode)
                    .map(|_| ())
                    .expect("couldn't send action message");
                return None;
            }
            '\u{0}' => {
                // ignore null messages
            }
            _ => {
                // ignore text entry
            }
        }
        None
    }
}
