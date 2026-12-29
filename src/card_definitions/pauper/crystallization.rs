pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedCreatureTargeted { spells_only: false },
        &[Instruction::ExileEventPermanent],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(
            0,
            &[ChoiceColor::White, ChoiceColor::Blue],
        )],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
