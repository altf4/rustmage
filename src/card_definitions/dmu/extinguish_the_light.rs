pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::Destroy,
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 4,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
