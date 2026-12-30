// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "All creatures get -1/-1 until end of turn.",
            &[Instruction::grow_group(BattlefieldGroup::CREATURES, -1, -1)],
        ),
        SpellMode {
            text: "Reveal target player's hand and choose an artifact or creature to discard.",
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::RevealTargetHandChoose {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                exile: false,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
