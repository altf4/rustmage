const CREATURE_OR_SPACECRAFT: TargetRule = TargetRule::Union(&[
    TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 1,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: 5,
    },
    TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 5,
        },
        predicate: &TargetPredicate::Subtype("Spacecraft"),
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(CREATURE_OR_SPACECRAFT)),
        &[
            Instruction::ReturnTargets(ReturnSpec::OWNER),
            Instruction::create_tokens(Card(5238), 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
