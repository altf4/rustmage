pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Blue; 2],
    ))],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEntersFromYourHand,
            guard: StepGuard::at_least(StatValue::SourceAttacking, 1),
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[Instruction::CreateTargetCopyTappedAttacking],
    }],
    ..CardRules::EMPTY
};
