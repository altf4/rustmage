const EVOKE: ManaCost = ManaCost::with_symbols(0, &[ChoiceColor::Red]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::grow(Subject::Targets, 2, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[EVOKE],
        cost_alternatives: &[EVOKE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
