pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[
            Instruction::CreateTargetCopyTappedAttackingDoubleForSubtypes(&[
                "Kraken",
                "Leviathan",
                "Octopus",
                "Serpent",
            ]),
        ],
    }],
    ..CardRules::EMPTY
};
