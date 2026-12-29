pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(12, 12),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YouAttack,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Make an attacking Dinosaur",
                &[Instruction::CreateSizedAttackingToken {
                    token: Card::from_catalogue_id(6070),
                    size: ResolvedStatValue::GreatestOtherAttackingCreaturePower,
                }],
            ),
            SpellMode::untargeted(
                "Make lifelink Vampires",
                &[Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5575),
                    amount: AmountValue::Stat(StatValue::OtherAttackingCreatureCount),
                    tapped: false,
                }],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
