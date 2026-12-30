pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::enters(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::GreatestFilteredCreatureToughness(CreatureFilter::OTHER_YOURS),
    )])],
    ..CardRules::EMPTY
};
