const OWN_GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(1),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::up_to(
                1,
                TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &OWN_GRAVEYARD,
                        predicate: &TargetPredicate::Legendary,
                    },
                    TargetRule::Filtered {
                        base: &OWN_GRAVEYARD,
                        predicate: &TargetPredicate::Subtype("Rat"),
                    },
                ]),
            ),
            program: &[Instruction::ExileTargetCopyCastPaid],
        },
    ],
    ..CardRules::EMPTY
};
