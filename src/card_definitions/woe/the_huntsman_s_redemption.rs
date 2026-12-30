pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5271), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::may_sacrifice(SacrificeFilter::CREATURE, 1),
                Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::AnyOf(&[SearchFilter::Creature, SearchFilter::BasicLand]),
                    1,
                )),
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 2, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
