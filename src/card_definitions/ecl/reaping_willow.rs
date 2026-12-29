// Direct typed behavior; complete Oracle and pinned XMage dependencies reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
                remove: Some((None, 2)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            &[Instruction::return_targets(ReturnSpec::OWNER)],
        )
    }],
    enters: Counters {
        plus_one: 0,
        minus_one: 2,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    keywords: Keywords::LIFELINK,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::Black, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(
                1,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(1, &[ChoiceColor::White; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
