pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: one(TargetRule::in_your_graveyard(ARTIFACT_KIND)),
        program: &[Instruction::GrantGraveyardCast(GraveyardCastKind::Cast)],
    }],
    ..CardRules::EMPTY
};
