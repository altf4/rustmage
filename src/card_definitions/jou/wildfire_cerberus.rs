pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red; 2])),
        &[Instruction::Monstrosity(AmountValue::Fixed(1))],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesMonstrous,
        &[Instruction::affect_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(2),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        )],
    )],
    ..CardRules::EMPTY
};
