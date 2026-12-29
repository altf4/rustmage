// Each "target" starts an independent optional group; overlapping legal identities may repeat.
const OWN_GRAVE: TargetRule = TargetRule::in_your_graveyard(0);
const OWN_CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, OWN_CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &OWN_GRAVE,
                    predicate: &TargetPredicate::Subtype("Mount"),
                },
            ),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &OWN_GRAVE,
                    predicate: &TargetPredicate::Subtype("Vehicle"),
                },
            ),
            TargetSpec::up_to(
                1,
                TargetRule::Filtered {
                    base: &OWN_CREATURE,
                    predicate: &TargetPredicate::NoAbilities,
                },
            ),
        ]),
        &[Instruction::all_targets(TargetMove::Hand)],
    ),
    ..CardRules::EMPTY
};
