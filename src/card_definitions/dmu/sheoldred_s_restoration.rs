pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[
            Instruction::RememberCount(AmountValue::TargetCardManaValue(0)),
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::IfKicked { skip: 2 },
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::Skip(1),
            Instruction::LoseLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
