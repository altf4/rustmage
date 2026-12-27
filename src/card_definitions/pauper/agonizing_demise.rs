pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutColors(4),
        }),
        &[
            Instruction::DestroyWithoutRegeneration,
            Instruction::IfKicked { skip: 1 },
            Instruction::DamagePlayersScaled(
                PlayerSet::TargetController,
                AmountValue::TargetCreaturePower,
            ),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 1,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
