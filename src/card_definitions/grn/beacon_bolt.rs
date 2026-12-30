const SPELLS_OWNED: StatValue = StatValue::CountUnion(&[
    CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
    CountFilter::exile(CastRelation::You, INSTANT_OR_SORCERY),
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Stat(SPELLS_OWNED))],
    ),
    extras: &CardExtras {
        jump_start: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
