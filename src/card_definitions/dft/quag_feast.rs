// Full pinned Oracle and XMage: choose before milling, compare at resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CreatureOrVehicle(CastRelation::Any),
            object(PLANESWALKER_KIND),
        ])),
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            Instruction::DestroyTargetsAtMostManaValue(AmountValue::Stat(StatValue::Count(
                CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                },
            ))),
        ],
    ),
    ..CardRules::EMPTY
};
