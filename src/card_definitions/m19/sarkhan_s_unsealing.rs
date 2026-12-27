// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreaturePowerRange {
                    minimum: 4,
                    maximum: 6,
                },
                ordinal: None,
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreaturePowerAtLeast(7),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageBattlefieldAndTargets {
                filters: &[BattlefieldFilter {
                    kinds: 1 | PLANESWALKER_KIND,
                    relation: 1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: Some(PlayerSet::Opponent),
                amount: 4,
                target_amount: 0,
            }],
        },
    ],
    ..CardRules::EMPTY
};
