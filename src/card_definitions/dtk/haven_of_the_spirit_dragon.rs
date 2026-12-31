const RECOVERY: TargetRule = TargetRule::Union(&[
    TargetRule::Filtered {
        base: &TargetRule::in_your_graveyard(CREATURE_KIND),
        predicate: &TargetPredicate::Subtype("Dragon"),
    },
    TargetRule::Filtered {
        base: &TargetRule::in_your_graveyard(PLANESWALKER_KIND),
        predicate: &TargetPredicate::Subtype("Ugin"),
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::CreatureSpellSubtype("Dragon")),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)).with_self_sacrifice(),
            one(RECOVERY),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    ..CardRules::EMPTY
};
