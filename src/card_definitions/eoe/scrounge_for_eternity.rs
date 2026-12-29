const CREATURE_OR_SPACECRAFT: TargetRule = TargetRule::Union(&[
    TargetRule::Object(ObjectTarget {
        kinds: CREATURE_KIND,
        max_mana: 5,
        ..ObjectTarget::YOUR_GRAVEYARD
    }),
    TargetRule::Filtered {
        base: &TargetRule::Object(ObjectTarget {
            max_mana: 5,
            ..ObjectTarget::YOUR_GRAVEYARD
        }),
        predicate: &TargetPredicate::Subtype("Spacecraft"),
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(CREATURE_OR_SPACECRAFT),
        &[
            Instruction::return_targets(ReturnSpec::OWNER),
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
