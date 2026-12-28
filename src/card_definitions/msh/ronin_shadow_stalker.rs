// Full Oracle and pinned XMage: spending permission belongs to the mana lot.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 0,
                alternatives: &[],
                additional: None,
                mana_component: false,
                tap: false,
                sacrifice: false,
                exile_self: false,
                discard: false,
                life: 2,
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(2),
                quality: &ManaQuality {
                    restriction: ManaRestriction::EquipmentSpellOrEquip,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            sorcery: false,
            once_per_turn: true,
        },
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 0,
                alternatives: &[],
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificeAttachedEquipment,
                    filter: SacrificeFilter {
                        subtype: Some("Equipment"),
                        ..SacrificeFilter::ANY
                    },
                }),
                mana_component: false,
                tap: true,
                sacrifice: false,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: -4,
                toughness: -4,
            }],
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
