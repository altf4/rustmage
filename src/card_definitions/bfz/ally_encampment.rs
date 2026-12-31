pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtype("Ally")),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget::YOURS),
                predicate: &TargetPredicate::Subtype("Ally"),
            }),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    ..CardRules::EMPTY
};
