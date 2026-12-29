// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfEvidence { skip: 2 },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Kinds(CREATURE_KIND | LAND_KIND),
                1,
            )),
            Instruction::Skip(1),
            Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1)),
        ],
    ),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    extras: &CardExtras {
        collect_evidence: Some((8, 0)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
