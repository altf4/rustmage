pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5277), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::RED),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURE_TOKENS,
            Keywords::HASTE,
        )],
    )],
    ..CardRules::EMPTY
};
