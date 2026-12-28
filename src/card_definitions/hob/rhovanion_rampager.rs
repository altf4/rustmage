pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::SacrificedPower,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ensure_army(Card::GoblinArmyToken),
                Instruction::Amass {
                    player: PlayerSet::Controller,
                    amount: AmountValue::SourceLastKnownPower,
                    subtype: &["Goblin"],
                    remember: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
