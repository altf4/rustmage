pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&[
                "Pilot", "Vehicle",
            ])),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(3)),
            one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Vehicle"),
            }),
            &[Instruction::animate(
                Subject::Targets,
                &AnimationSpec::artifact(AnimationDuration::EndOfTurn),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
