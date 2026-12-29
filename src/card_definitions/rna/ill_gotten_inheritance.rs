// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::damage_players(PlayerSet::Opponent, 1),
            Instruction::gain_life(1),
        ],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black]))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::damage(4), Instruction::gain_life(4)],
    )],
    ..CardRules::EMPTY
};
