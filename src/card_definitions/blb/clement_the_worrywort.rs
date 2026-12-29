pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeTapMana {
            subtype: "Frog",
            production: ManaProduction::Tagged {
                production: &ManaProduction::Choice {
                    mask: 2 | 16,
                    amount: 1,
                },
                quality: &ManaQuality {
                    restriction: ManaRestriction::CreatureSpells,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            },
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEnters {
            relation: CastRelation::You,
            other: false,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::YOUR_CREATURE,
                predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
            },
        ),
        program: &[Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
