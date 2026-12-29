// Direct typed rules from pinned Oracle and XMage; gated pending integration tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureAttacks,
        &[Instruction::EventObjectDamagePlayers(
            PlayerSet::Opponent,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(4)),
        &[
            Instruction::create_tokens(Card(5298), 1),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HASTE),
        ],
    )],
    ..CardRules::EMPTY
};
