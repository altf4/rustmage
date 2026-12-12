pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 2,
        colored: [0, 2, 0, 0, 0, 0],
    })],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEntersFromYourHand,
            guard: StepGuard::Expression {
                value: StatValue::SourceAttacking,
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[Instruction::CreateTargetCopyTappedAttacking],
    }],
    ..CardRules::EMPTY
};
