const fn own_graveyard(kinds: u8) -> TargetRule {
    TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::ManaValueAtMost {
                base: &TargetRule::Union(&[
                    own_graveyard(16),
                    TargetRule::Filtered {
                        base: &own_graveyard(32),
                        predicate: &TargetPredicate::WithoutSubtype("Aura"),
                    },
                ]),
                amount: AmountValue::ChosenX,
                maximum: None,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::UpToTargets(AmountValue::ChosenX),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 6,
                skip: 2,
            },
            Instruction::ReturnGraveyardTargetsAnimated {
                animation: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                x_counters: None,
            },
            Instruction::Skip(1),
            Instruction::ReturnTargets(ReturnSpec::OWNER),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
