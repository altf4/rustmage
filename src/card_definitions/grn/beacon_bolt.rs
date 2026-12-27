const SPELLS_OWNED: StatValue = StatValue::CountUnion(&[
    CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 4 | 8,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
    CountFilter {
        zone: CountZone::Exile,
        relation: 0,
        kind: 4 | 8,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    },
]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageScaled(AmountValue::Stat(SPELLS_OWNED))],
    ),
    extras: &CardExtras {
        jump_start: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
