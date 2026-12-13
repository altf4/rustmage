pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CastLibraryTopUpToSourcePower {
                amount: 7,
                spell_kinds: 4 | 8,
            },
            Instruction::BottomLookedLibraryRandom,
        ],
    }],
    ..CardRules::EMPTY
};
