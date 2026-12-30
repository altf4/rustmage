pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::return_controlled(SacrificeFilter::OTHER_CREATURE, None),
    ])],
    ..CardRules::EMPTY
};
