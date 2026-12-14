pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::Stat(StatValue::ControllerForetoldCards),
                    factor: 2,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([1, 1, 0, 0, 0, 0]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::ForetellOrSpellWithForetell,
                    retention: ManaRetention::Step,
                    spell_bonus: ManaSpellBonus::None,
                },
            })],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::HasForetell,
            }),
            program: &[Instruction::ReturnToHand],
        },
    ],
    ..CardRules::EMPTY
};
