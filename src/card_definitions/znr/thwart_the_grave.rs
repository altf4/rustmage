const OWN_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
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
            TargetSpec {
                rule: TargetRule::Union(&[
                    party_role(&TargetPredicate::Subtype("Cleric")),
                    party_role(&TargetPredicate::Subtype("Rogue")),
                    party_role(&TargetPredicate::Subtype("Warrior")),
                    party_role(&TargetPredicate::Subtype("Wizard")),
                ]),
                min: 0,
                max: 1,
            },
        ]),
        &[Instruction::ReturnAllTargetsToBattlefield],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, PARTY_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[PARTY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
