// Complete pinned Oracle/XMage body; return is a paid cost before priority.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                colored: [0; 6],
                generic: 3,
                alternatives: &[],
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter {
                        source_only: true,
                        ..SacrificeFilter::ANY
                    },
                }),
                mana_component: true,
                tap: true,
                sacrifice: false,
                exile_self: false,
                discard: false,
                life: 0,
                remove: None,
                loyalty: None,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::search(SearchSpec::to_battlefield(
                    SearchFilter::Subtype("Gate"),
                    1,
                    false,
                )),
                Instruction::WinIfDistinctSubtypeNames {
                    subtype: "Gate",
                    minimum: 10,
                },
            ],
            sorcery: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
