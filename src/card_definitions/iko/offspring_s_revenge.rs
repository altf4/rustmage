pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Colors(1 | 4 | 8),
        }),
        program: &[
            Instruction::ExileAndCopyGraveyardCardRememberEntrants(&CopyExceptions {
                base: Some((1, 1)),
                ..CopyExceptions::NONE
            }),
            Instruction::GrantRememberedCreaturesUntilNextTurn(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};
