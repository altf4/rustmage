pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAlone(&["Samurai", "Warrior"]),
        targets: one(TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
        program: &[Instruction::GrantGraveyardCast(GraveyardCastKind::Cast)],
    }],
    ..CardRules::EMPTY
};
