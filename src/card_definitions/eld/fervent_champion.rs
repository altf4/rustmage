const PRINTED: Keywords = Keywords::FIRST_STRIKE.union(Keywords::HASTE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: PRINTED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 0,
                    other: true,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::Subtype("Knight"),
        }),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 0,
        }],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::IntrinsicKeywords(PRINTED)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EquipTargetReduction(3)],
        },
    ],
    ..CardRules::EMPTY
};
