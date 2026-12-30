const NO_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const LEGENDARY_ATTACHMENT: StatValue = StatValue::AttachedPermanentIsLegendary;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<1>(
                CounterSubject::Related,
            )],
        ),
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentConditionalTrigger {
                    condition: LEGENDARY_ATTACHMENT,
                    ability: 1,
                },
                StaticAbilityFragment::AttachmentConditionalBonus {
                    condition: LEGENDARY_ATTACHMENT,
                    bonus: EquipmentSpec {
                        stats: Stats {
                            power: 1,
                            toughness: 1,
                        },
                        ..NO_BONUS
                    },
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
