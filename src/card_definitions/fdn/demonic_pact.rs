pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "This enchantment deals 4 damage to any target and you gain 4 life.",
                    targets: one(TargetRule::Any),
                    program: &[Instruction::damage(4), Instruction::gain_life(4)],
                },
                SpellMode {
                    text: "Target opponent discards two cards.",
                    targets: one(TargetRule::OPPONENT),
                    program: &[Instruction::discard_from(
                        PlayerSet::Targeted,
                        AmountValue::Fixed(2),
                    )],
                },
                SpellMode::untargeted("Draw two cards.", &[Instruction::draw(2)]),
                SpellMode::untargeted(
                    "You lose the game.",
                    &[Instruction::LoseGame(PlayerSet::Controller)],
                ),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    ..CardRules::EMPTY
};
