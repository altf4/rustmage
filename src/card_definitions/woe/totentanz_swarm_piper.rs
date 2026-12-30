pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::SELF_OR_YOUR_CREATURE_DIES.nontoken(),
        &[Instruction::create_tokens(Card(5323), 1)],
    )],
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
