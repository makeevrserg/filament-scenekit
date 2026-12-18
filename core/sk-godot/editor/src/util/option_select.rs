use godot::classes::OptionButton;
use godot::obj::Gd;

pub(crate) fn select_option(picker: &mut Gd<OptionButton>, options: &[String], current: &str) {
    let selected = options.iter().position(|option| option == current);
    let Some(index) = selected else {
        return;
    };
    let is_in_range = (index as i32) < picker.get_item_count();
    if is_in_range {
        picker.select(index as i32);
    }
}
