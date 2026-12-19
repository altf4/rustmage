use super::*;
use Instruction::*;

pub(super) fn exercise(audit: &mut Audit) {
    const NAMES: CardRules = spell(&[SearchGraveyardHandLibraryForNames([
        "Short Bow",
        "Swiftfoot Boots",
    ])]);
    const HAND: CardRules = spell(&[SearchHandAndOrLibrary(SearchFilter::Creature)]);
    for (rule, zones) in [
        (
            &NAMES,
            Action::ChooseGraveyardHandLibrarySearchZones {
                graveyard: true,
                hand: true,
                library: true,
            },
        ),
        (
            &HAND,
            Action::ChooseHandLibrarySearchZones {
                hand: true,
                library: true,
            },
        ),
    ] {
        let mut t = Deal::new(&["Opt", "Bear Cub", "Short Bow"])
            .top(&["Swiftfoot Boots", "Grizzly Bears"])
            .rules("Opt", rule)
            .start(audit);
        t.resolve("Opt");
        t.act(zones);
        t.first(K::HandLibrarySearch);
    }
    {
        const ZONES: CardRules = spell(&[
            Mill(PlayerSet::Controller, MillAmount::Fixed(1)),
            SearchLibraryAndOrGraveyardToHand(SearchFilter::Creature),
        ]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &ZONES)
            .top(&["Bear Cub", "Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        t.act(Action::ChooseSearchZones {
            library: true,
            graveyard: true,
        });
        t.first(K::LibraryGraveyardSearch);
    }
    {
        const SEARCH: CardRules = spell(&[Search(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 1,
            destination: SearchDestination::HandOrGraveyard,
            tapped: false,
            reveal: true,
        })]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &SEARCH)
            .top(&["Bear Cub", "Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
        if t.game().legal_actions().contains(&Action::FinishSearch) {
            t.act(Action::FinishSearch);
        }
        t.pick(|a| matches!(a, Action::ChooseSearchDestination { .. }));
    }
    {
        // A distributed search changes actor and exposes just the chosen cards.
        const SPLIT: CardRules = spell(&[Search(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 2,
            destination: SearchDestination::OpponentChosenHandRestGraveyard,
            tapped: false,
            reveal: true,
        })]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &SPLIT)
            .top(&["Bear Cub", "Grizzly Bears", "Hill Giant"])
            .start(audit);
        t.resolve("Opt");
        for _ in 0..2 {
            t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
        }
        t.act(Action::FinishSearch);
        assert_eq!(t.game().observe(P1).decision, "library_search_destination");
        t.pick(|a| matches!(a, Action::ChooseSearchHand { .. }));
    }
}
