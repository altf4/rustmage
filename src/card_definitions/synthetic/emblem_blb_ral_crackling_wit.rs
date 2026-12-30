pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantInstantSorceryStorm { ability: 0 }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Reflexive),
        &[Instruction::copy_spell(
            SpellCopyCount::EarlierSpellsThisTurn,
        )],
    )],
    ..CardRules::EMPTY
};
