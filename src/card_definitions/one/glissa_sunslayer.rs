pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "You draw a card and lose 1 life.",
                &[Instruction::draw(1), Instruction::lose_life(1)],
            ),
            SpellMode {
                text: "Destroy target enchantment.",
                targets: one(TargetRule::ENCHANTMENT),
                program: &[Instruction::DESTROY],
            },
            SpellMode {
                text: "Remove up to three counters from target permanent.",
                targets: one(TargetRule::PERMANENT),
                program: &[Instruction::RemoveUpToTargetCounters(3)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
