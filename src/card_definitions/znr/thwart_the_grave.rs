const OWN_CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
const fn party_role(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &OWN_CREATURE,
        predicate,
    }
}

const PARTY_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::PartySize,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(OWN_CREATURE),
            TargetSpec::up_to(
                1,
                TargetRule::Union(&[
                    party_role(&TargetPredicate::Subtype("Cleric")),
                    party_role(&TargetPredicate::Subtype("Rogue")),
                    party_role(&TargetPredicate::Subtype("Warrior")),
                    party_role(&TargetPredicate::Subtype("Wizard")),
                ]),
            ),
        ]),
        &[Instruction::all_targets(TargetMove::Battlefield(
            ReturnSpec::OWNER,
        ))],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(PARTY_DISCOUNT)],
    }],
    ..CardRules::EMPTY
};
