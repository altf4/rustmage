// Sorcery timing, tap, sacrifice and exact graveyard targets use the normal payment route.
const OWN_GRAVE: TargetRule = TargetRule::in_your_graveyard(0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::surveil(1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black, ChoiceColor::Green],
                ))
            },
            one(TargetRule::Union(&[
                TargetRule::in_your_graveyard(CREATURE_KIND),
                TargetRule::Filtered {
                    base: &OWN_GRAVE,
                    predicate: &TargetPredicate::Subtype("Vehicle"),
                },
            ])),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
