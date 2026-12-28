pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 17,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 3,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::CastHandFreeUpToCardManaValue(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
