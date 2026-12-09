const REFLECT: ReplacementSpec = ReplacementSpec::PreventSelfDamageWithReflexive { ability: 0 };
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Any,
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[Instruction::DamageScaled(
            AmountValue::PreventedDamageAmount,
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REFLECT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REFLECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
