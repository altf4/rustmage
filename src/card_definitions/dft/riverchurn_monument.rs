// Each recipient mills its own frozen graveyard count; exhaust uses exact object history.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)),
            TargetPlan::up_to(2, TargetRule::PLAYER),
            &[Instruction::mill(PlayerSet::Targeted, 2)],
        ),
        ActivatedAbility {
            exhaust: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2])),
                TargetPlan::up_to(2, TargetRule::PLAYER),
                &[Instruction::Mill(
                    PlayerSet::Targeted,
                    MillAmount::RecipientGraveyard,
                )],
            )
        },
    ],
    extras: &CardExtras {
        exhaust_mask: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
