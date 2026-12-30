pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
                predicate: &TargetPredicate::Subtype("Merfolk"),
            },
            TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
                predicate: &TargetPredicate::Subtype("Kithkin"),
            },
        ])),
        &[Instruction::PreventDamageToTargetsThisTurn],
    )],
    ..CardRules::EMPTY
};
