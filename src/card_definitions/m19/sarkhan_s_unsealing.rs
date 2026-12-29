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
            program: &[Instruction::damage(4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreaturePowerAtLeast(7),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES_OR_PLANESWALKERS,
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(4),
                    players: GroupDamagePlayers::AfterPermanents(PlayerSet::Opponent),
                    target_amount: 0,
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
