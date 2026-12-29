const SPELLS_OWNED: StatValue = StatValue::CountUnion(&[
    CountFilter::in_your_graveyard(4 | 8),
    CountFilter::exile(CastRelation::You, 4 | 8),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Damage(AmountValue::Stat(SPELLS_OWNED))],
    ),
    extras: &CardExtras {
        jump_start: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
