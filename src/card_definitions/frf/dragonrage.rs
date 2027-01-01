pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::add_mana(
                ManaUnit::Colored(ChoiceColor::Red),
                AmountValue::Stat(StatValue::AttackingCreatures),
            ),
            Instruction::GrantAttackingCreatureActivationUntilEndOfTurn(0),
        ],
    ),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::grow(Subject::Source, 1, 0)],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
