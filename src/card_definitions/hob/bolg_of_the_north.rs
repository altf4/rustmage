// Complete typed Oracle behavior; pinned source evidence is in the paired record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice_remembering(
                    SacrificeFilter::OTHER_CREATURE,
                    SacrificeValue::Power { double_for: None },
                    1,
                ),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OTHER_CREATURE),
            program: &[
                Instruction::DamageForExcess(AmountValue::SacrificeCostPower),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::ExcessDamage,
                    minimum: 1,
                    skip: 2,
                },
                Instruction::ensure_army(Card::GoblinArmyToken),
                Instruction::Amass {
                    player: PlayerSet::Controller,
                    amount: AmountValue::ExcessDamage,
                    subtype: &["Goblin"],
                    remember: false,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
