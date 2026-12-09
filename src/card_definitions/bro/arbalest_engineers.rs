pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Deal 1 damage",
                targets: one(TargetRule::Any),
                program: &[Instruction::Damage(1)],
            },
            SpellMode {
                text: "Give a counter, trample, and haste",
                targets: one(TargetRule::Creature),
                program: &[
                    Instruction::PutCounters {
                        subject: Subject::Targets,
                        kind: CounterKind::PlusOne,
                        amount: 1,
                    },
                    Instruction::GrantKeywords {
                        subject: Subject::Targets,
                        keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
                    },
                ],
            },
            SpellMode {
                text: "Create a tapped Powerstone",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokensFor {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(6972),
                    amount: 1,
                    tapped: true,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
