pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: true,
            own_turn: false,
        },
        &[Instruction::create_tokens(Card(9596), 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::ANY
            }),
            predicate: &TargetPredicate::Subtype("Cleric"),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::LIFELINK,
        }],
    )],
    ..CardRules::EMPTY
};
