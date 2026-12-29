pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::Draw(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::CountWithColors {
            filter: CountFilter::battlefield(CastRelation::Opponent, CREATURE_KIND),
            mask: colors::BLACK,
        }),
    )])],
    ..CardRules::EMPTY
};
