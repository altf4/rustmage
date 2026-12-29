pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 3),
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5313), 1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White; 3]))
            },
            one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Angel"),
            }),
            &[
                Instruction::put_counters(Subject::Targets, CounterKind::Enlightened, 1),
                Instruction::GrantKeywordsForIncarnation {
                    subject: Subject::Targets,
                    keywords: Keywords::CANT_LOSE_GAME_AND_OPPONENTS_CANT_WIN,
                },
            ],
        )
    }],

    ..CardRules::EMPTY
};
