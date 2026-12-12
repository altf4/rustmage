pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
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
