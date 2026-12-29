// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::NONE)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(0, 0)],
        },
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedDealtCombatDamage,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::equip(generic(1)),
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 1)),
                ..ActivationCost::ZERO
            },
            &[Instruction::modal(&[
                SpellMode {
                    text: "Untap target land.",
                    targets: one(TargetRule::LAND),
                    program: &[Instruction::Untap(Subject::Targets)],
                },
                SpellMode {
                    text: "Target creature can't block this turn.",
                    targets: one(TargetRule::CREATURE),
                    program: &[Instruction::prevent_blocking(Subject::Targets)],
                },
                SpellMode::untargeted(
                    "Put a +1/+1 counter on equipped creature.",
                    &[Instruction::put_counters(
                        Subject::Attached,
                        CounterKind::PlusOne,
                        1,
                    )],
                ),
            ])],
        ),
    ],
    ..CardRules::EMPTY
};
