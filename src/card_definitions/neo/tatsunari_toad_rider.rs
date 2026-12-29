pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(
                StatValue::NamedCount {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    name: "Keimi",
                },
                0,
            ),
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Enchantment,
                ordinal: None,
            },
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(7503), 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Green])],
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Subtype("Frog"),
        }),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
            },
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::ONLY_FLYING_OR_REACH_BLOCKERS,
            },
        ],
    )],
    ..CardRules::EMPTY
};
