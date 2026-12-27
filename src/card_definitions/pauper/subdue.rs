pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PreventDamageFromTargetsThisTurn { combat_only: true },
            Instruction::GrowScaled {
                subject: Subject::Targets,
                power: 0,
                toughness: 1,
                amount: AmountValue::TargetPermanentManaValue(0),
            },
        ],
    ),
    ..CardRules::EMPTY
};
