// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(2, TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            TargetSpec::one(TargetRule::PLAYER),
            TargetSpec::up_to(
                4,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(0, TargetRelation::Any),
                    constraint: TargetGroupConstraint::GraveyardOwnerOfPlayerGroup(1),
                },
            ),
        ]),
        &[
            Instruction::SelectGroup(0),
            Instruction::RETURN_TO_HAND,
            Instruction::ShuffleGraveyardTargets {
                library: ShuffleLibrary::Target(1),
                cards_group: 2,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),

    ..CardRules::EMPTY
};
