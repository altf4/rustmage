// Direct typed behavior from the paired Oracle and pinned XMage sources.
const QUALIFYING: Keywords = Keywords::FIRST_STRIKE
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::VIGILANCE)
    .union(Keywords::HASTE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: QUALIFYING,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureWithAnyKeywordAttackDeclarationAtLeast {
                keywords: QUALIFYING,
                minimum: 2,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::TransformSource],
        },
    ],
    ..CardRules::EMPTY
};
