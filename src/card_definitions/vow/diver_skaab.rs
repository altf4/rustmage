pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Exploit]),
        TriggeredAbility {
            condition: TriggerCondition::SelfExploits,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
        },
    ],
    ..CardRules::EMPTY
};
