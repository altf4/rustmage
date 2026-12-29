// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Each opponent sacrifices a nontoken artifact of their choice.",
            targets: TargetPlan::NONE,
            program: &[Instruction::sacrifice(
                PlayerSet::Opponent,
                SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::ARTIFACT
                },
                1,
            )],
        },
        SpellMode {
            text: "Return target artifact or creature card with mana value 2 or less from your graveyard to the battlefield.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 17,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 2,
            })),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
        },
        SpellMode {
            text: "Creatures you control get +1/+1 and gain trample until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::TRAMPLE,
                },
            )],
        },
    ]),
    ..CardRules::EMPTY
};
