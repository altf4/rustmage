pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    keywords: Keywords::HEXPROOF,
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::any_color(3),
    )])],
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Controller,
        SacrificeFilter::LAND,
        2,
    )])],
    ..CardRules::EMPTY
};
