pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CombatDamageToController,
        &[Instruction::SacrificeSource],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(2))],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::REACH).when(StatValue::SourceMonstrous),
        )],
    }],
    ..CardRules::EMPTY
};
