// Full Oracle and pinned XMage: spending permission belongs to the mana lot.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    life: 2,
                    ..ActivationCost::ZERO
                },
                &[Instruction::AddMana(ManaProduction::Tagged {
                    production: &ManaProduction::any_color(2),
                    quality: &ManaQuality::restricted(ManaRestriction::EquipmentSpellOrEquip),
                })],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::SacrificeAttachedEquipment,
                        filter: SacrificeFilter {
                            subtype: Some("Equipment"),
                            ..SacrificeFilter::ANY
                        },
                    }),
                    ..ActivationCost::TAP
                },
                one(TargetRule::CREATURE),
                &[Instruction::grow(Subject::Targets, -4, -4)],
            )
        },
    ],
    ..CardRules::EMPTY
};
