// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: PLANESWALKER_KIND as u8,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::DestroyCounted {
                kinds: PLANESWALKER_KIND,
            },
            Instruction::ChooseControlledPermanentForCounters {
                filter: SacrificeFilter {
                    kinds: PLANESWALKER_KIND as u8,
                    nonland: false,
                    other: false,
                    source_only: false,
                    keywords: Keywords::NONE,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                kind: CounterKind::Loyalty,
                amount: AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 2,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
