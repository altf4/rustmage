const GRAVE: TargetRule = TargetRule::in_your_graveyard(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::mill(
        PlayerSet::Controller,
        3,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Black, ChoiceColor::Green],
                ))
            },
            one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &GRAVE,
                    predicate: &TargetPredicate::Kinds(CREATURE_KIND),
                },
                TargetRule::Filtered {
                    base: &GRAVE,
                    predicate: &TargetPredicate::Subtype("Spacecraft"),
                },
            ])),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        )
    }],
    ..CardRules::EMPTY
};
