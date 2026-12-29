pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealTargetHandChoose {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                exile: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::search_required(SearchSpec {
                    filter: SearchFilter::Any,
                    maximum: 1,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: false,
                }),
                Instruction::lose_life(3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        },
    ],
    ..CardRules::EMPTY
};
