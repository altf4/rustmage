pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            object(PLANESWALKER_KIND),
        ])),
        &[
            Instruction::Damage(AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Vampire"),
                basic: false,
                other: false,
                cards_only: false,
            }))),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
