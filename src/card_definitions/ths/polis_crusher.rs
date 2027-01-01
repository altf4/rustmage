pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFrom(
            ProtectionQuality::Enchantments,
        )],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        &[Instruction::Monstrosity(AmountValue::Fixed(3))],
    )],
    triggers: &[TriggeredAbility {
        // Monstrous cannot revert for this incarnation. Its last known
        // status still satisfies the condition if it leaves before resolution.
        condition: TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::SourceMonstrous, 1),
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        },
        targets: one(TargetRule::permanent(
            ENCHANTMENT_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
