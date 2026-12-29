const CREATE_RAT: &[Instruction] = &[Instruction::create_tokens(Card(5323), 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::dies(CREATE_RAT),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            CREATE_RAT,
        ),
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::Subtype("Rat"),
            },
            predicate: &TargetPredicate::Attacking,
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    ..CardRules::EMPTY
};
