// expect: E0277 is not satisfied
// The operator traits are closed: a type outside the crate cannot say it is ordered, so no operator takes it.
pub struct Mine {
    pub first: u8,
    pub second: u8,
}
impl PartialEq for Mine { fn eq(&self, other: &Self) -> bool { self.first == other.first && self.second == other.second } }
impl Eq for Mine {}
impl PartialOrd for Mine { fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) } }
impl Ord for Mine { fn cmp(&self, other: &Self) -> std::cmp::Ordering { (self.first, self.second).cmp(&(other.first, other.second)) } }
impl operators::compare::Ordered for Mine {}
