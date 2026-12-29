pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted("Cure Wounds", &[Instruction::gain_life(2)]),
        SpellMode {
            text: "Dispel Magic",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Gentle Repose",
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE],
        },
    ])])],

    ..CardRules::EMPTY
};
