pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
            Instruction::ReturnToHand,
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 3,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::Scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
