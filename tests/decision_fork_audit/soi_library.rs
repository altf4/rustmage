use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SPLIT: CardRules = spell(&[Instruction::search(SearchSpec {
        filter: SearchFilter::BasicLand,
        maximum: 2,
        destination: SearchDestination::ControllerChosenHandRestGraveyard,
        tapped: false,
        reveal: true,
    })]);
    {
        let mut t = Deal::new(&["Opt"])
            .top(&["Forest", "Island", "Shock"])
            .rules("Opt", &SPLIT)
            .start(audit);
        t.resolve("Opt");
        let mut found = Vec::new();
        for name in ["Forest", "Island"] {
            let card = t
                .game()
                .legal_actions()
                .into_iter()
                .find_map(|a| match a {
                    Action::ChooseSearch { card }
                        if t.game().object_view(card).card == named(name) =>
                    {
                        Some(card)
                    }
                    _ => None,
                })
                .unwrap();
            found.push(card);
            t.act(Action::ChooseSearch { card });
            assert!(t.game().observe(P1).search_distribution.is_none());
        }
        t.act(Action::FinishSearch);
        assert_eq!(t.game().actor(), Some(P0));
        assert_eq!(
            t.game()
                .observe(P1)
                .search_distribution
                .unwrap()
                .candidates
                .len(),
            2
        );
        t.act(Action::ChooseSearchHand {
            object: t.game().object_ref(found[1]),
        });
        assert_eq!(t.game().object_view(found[0]).zone, Zone::Graveyard);
        assert_eq!(t.game().object_view(found[1]).zone, Zone::Hand);
    }
    const OFFER: CardRules = spell(&[Instruction::RevealTopOpponentMayMillForDamage]);
    for accept in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .top(&["Hill Giant"])
            .rules("Opt", &OFFER)
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.game().actor(), Some(P1));
        t.act(Action::ChooseOptional { accept });
        assert_eq!(
            t.game().object_view(t.id("Hill Giant")).zone,
            if accept { Zone::Graveyard } else { Zone::Hand }
        );
    }
    const RETURN: CardRules = spell(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnDistinctManaValuesToHand,
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(0),
            optional_skip: None,
        },
        Instruction::PutSourceInLibrary {
            origin: Zone::Stack,
            position: LibraryPosition::Bottom,
        },
    ]);
    {
        let mut t = Deal::new(&["Think Twice", "Opt"])
            .rules("Opt", &RETURN)
            .start(audit);
        t.resolve("Think Twice");
        t.resolve("Opt");
        t.act(Action::SelectGraveyardReturn {
            object: t.game().object_ref(t.id("Think Twice")),
        });
        t.act(Action::FinishEffectChoice);
        assert_eq!(t.game().object_view(t.id("Think Twice")).zone, Zone::Hand);
    }
    const PILES: CardRules = CardRules {
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..spell(&[Instruction::PartitionRevealedLibraryPiles(
            AmountValue::Sum(&[AmountValue::ChosenX, AmountValue::Fixed(1)]),
        )])
    };
    let mut t = Deal::new(&["Mind Spring"])
        .top(&["Forest", "Island"])
        .rules("Mind Spring", &PILES)
        .start(audit);
    t.announce("Mind Spring");
    t.act(Action::ChooseX { value: 1 });
    t.finish_payment();
    t.pass();
    for actor in [P0, P0, P1] {
        assert_eq!(t.game().actor(), Some(actor));
        t.first(K::LinkedChoice);
    }
    assert_eq!(t.kind(), K::Priority);
}
