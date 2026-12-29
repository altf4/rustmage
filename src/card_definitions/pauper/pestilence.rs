pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_most(
                StatValue::Count(CountFilter::battlefield(CastRelation::Any, CREATURE_KIND)),
                0,
            ),
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::SacrificeSource],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Each),
                target_amount: 0,
                exile_if_dies: None,
            },
        )],
    )],
    ..CardRules::EMPTY
};
