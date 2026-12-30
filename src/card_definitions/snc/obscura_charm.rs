const OWN_SMALL_PERMANENT: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: PERMANENT_KINDS,
    max_mana: 3,
    ..ObjectTarget::YOUR_GRAVEYARD
});
const fn colors(number: u8) -> TargetRule {
    match number {
        2 => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(2)),
        },
        3 => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(3)),
        },
        4 => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(4)),
        },
        _ => TargetRule::Filtered {
            base: &OWN_SMALL_PERMANENT,
            predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(5)),
        },
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return a multicolored permanent card tapped",
            targets: one(TargetRule::Union(&[
                colors(2),
                colors(3),
                colors(4),
                colors(5),
            ])),
            program: &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
        },
        SpellMode {
            text: "Counter an instant or sorcery spell",
            targets: one(TargetRule::spell(INSTANT_OR_SORCERY)),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Destroy a creature or planeswalker with mana value 3 or less",
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                max_mana: 3,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
