pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter {
                attacking: true,
                ..CreatureFilter::YOURS
            },
            Keywords::DEATHTOUCH,
        ))],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        &[Instruction::modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Deal 2 damage to target creature with flying.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Keyword(Keywords::FLYING),
                }),
                program: &[Instruction::damage(2)],
            },
            SpellMode::untargeted("Gain 3 life.", &[Instruction::gain_life(3)]),
            SpellMode {
                text: "Put up to four target cards from your graveyard on the bottom of your library in any order.",
                targets: TargetPlan::up_to(4, TargetRule::in_your_graveyard(0)),
                program: &[Instruction::PutOwnGraveyardTargetsOnBottom],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
