// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::CREATURE),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
                skip: 1,
            },
            Instruction::prevent_blocking(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
