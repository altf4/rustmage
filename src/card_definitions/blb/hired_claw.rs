// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::attack_with(1, AttackerFilter::Subtype("Lizard")),
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage(1)],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::OpponentLostLifeThisTurn, 1),
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        )
    }],
    ..CardRules::EMPTY
};
