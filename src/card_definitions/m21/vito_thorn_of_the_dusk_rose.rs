pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LoseGainedLife(PlayerSet::Targeted)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black; 2])),
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::LIFELINK,
        )],
    )],
    ..CardRules::EMPTY
};
