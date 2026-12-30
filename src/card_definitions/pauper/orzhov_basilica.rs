pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::LAND,
        None,
    )])],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Fixed([1, 0, 1, 0, 0, 0]),
    )])],
    ..CardRules::EMPTY
};
