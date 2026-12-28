pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Choice {
                mask: 24,
                amount: 1,
            },
            quality: &ManaQuality {
                restriction: ManaRestriction::Unrestricted,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Turn,
            },
        })],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter {
                    subtype: Some("Wolf"),
                    ..CreatureFilter::OTHER_YOURS
                },
                CreatureFilter {
                    subtype: Some("Werewolf"),
                    ..CreatureFilter::OTHER_YOURS
                },
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
