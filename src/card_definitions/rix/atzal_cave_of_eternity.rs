// Direct typed behavior from the paired Oracle and pinned XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Black, ChoiceColor::Green],
            )),
            one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        ),
    ],
    ..CardRules::EMPTY
};
