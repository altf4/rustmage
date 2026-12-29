// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfBargained { skip: 1 },
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
            ),
            Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1)),
        ],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(0),
        bargain_targets: Some(one(TargetRule::your_permanent(LAND_KIND))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
