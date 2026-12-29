// Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "This artifact deals 2 damage to target opponent.",
                targets: one(TargetRule::OPPONENT),
                program: &[Instruction::damage(2)],
            },
            SpellMode::untargeted("You gain 3 life.", &[Instruction::gain_life(3)]),
        ])],
    )],
    ..CardRules::EMPTY
};
