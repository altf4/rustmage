// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&[
                "Dragon", "Omen",
            ])),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Dragon"),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
