pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[
                Instruction::CaptureEntryResult,
                Instruction::ReturnTargetTappedAttacking,
                Instruction::GrantEntryResultTriggers(&[1]),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(
                &TriggerCondition::StateControllerLacksLegendarySubtype("Vampire"),
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileBattlefieldSource],
        },
    ],
    ..CardRules::EMPTY
};
