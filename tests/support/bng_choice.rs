use rustmage_core::cards::{authored::CardRules, *};

pub(super) const RETURN_X: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeXPermanents,
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Black, ChoiceColor::Black],
            ))
        },
        TargetPlan::up_to(usize::MAX, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::TargetsExactlyX,
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
        ],
    )],
    ..CardRules::EMPTY
};

pub(super) const PARTITION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SeparatePermanentsIntoThreePilesAndSacrificeAtRandom],
    ),
    ..CardRules::EMPTY
};
