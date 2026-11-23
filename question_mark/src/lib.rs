
pub struct One {
    first_layer:Option<Two>,
}
pub struct Two {
    // expected public fields
    second_layer:Option<Three>,
}
pub struct Three {
    // expected public fields
    third_layer:Option<Four>,
}
pub struct Four {
    // expected public fields
    fourth_layer:Option<u16>,
}

impl One {
    pub fn get_fourth_layer(self) -> Option<u16> {
        let tows=self.first_layer?;
        let thre=tows.second_layer?;
        let four=thre.third_layer?;
        four.fourth_layer
    }
}
