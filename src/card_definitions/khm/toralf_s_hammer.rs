pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            one(TargetRule::Any),
            &[
                Instruction::DamageByObject {
                    actor: DamageActor::Event(AmountValue::Fixed(3)),
                    players: None,
                },
                Instruction::ReturnAttachmentGrantorToHand,
            ],
        ),
        ActivatedAbility::equip(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentIsLegendary,
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 3,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                },
            }],
        },
    ],
    extras: &CardExtras {
        attachment_activation_unattach_costs: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
