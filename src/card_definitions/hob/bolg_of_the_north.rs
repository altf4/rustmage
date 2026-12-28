// Complete typed Oracle behavior; pinned source evidence is in the paired record.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1),
                Instruction::ReflexiveSacrificedPower { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[
                Instruction::DamageForExcess(AmountValue::ReflexiveSacrificedPower),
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
