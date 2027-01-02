//! Public APNAP choices followed by one simultaneous sacrifice event.
use crate::{forks::branch, passes, support::*};
use Player::P0 as P;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const TYPES: u16 = ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND | LAND_KIND | PLANESWALKER_KIND;
const DISTINCT: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::SacrificeDistinctCardTypes(TYPES),
    amount: AmountValue::Fixed(5),
    players: PlayerSet::Each,
    filter: SacrificeFilter {
        kinds: TYPES,
        ..SacrificeFilter::ANY
    },
    optional_skip: None,
};
const RELEASE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[DISTINCT]),
    ..CardRules::EMPTY
};

fn sacrifice(g: &Game, card: CardId) -> Action {
    Action::Sacrifice {
        object: g.object_ref(card),
    }
}

#[test]
fn distinct_sacrifice_candidates_share_one_prohibition_scan_per_choice() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &RELEASE)]);
    for width in [16, 64] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Divination", Zone::Hand);
        let creature = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let artifacts: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Ornithopter", Zone::Battlefield))
            .collect();
        cast(&mut g, spell, None);
        passes(&mut g);
        for selected in [false, true] {
            assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
            Game::take_sacrifice_prohibition_provider_rows();
            let menu = g.legal_actions();
            let rows = Game::take_sacrifice_prohibition_provider_rows();
            assert!(
                rows <= 2 * g.state.objects.len(),
                "{rows} provider rows for {width} artifact creatures, selected={selected}"
            );
            let expected: Vec<_> = (!selected)
                .then_some(creature)
                .into_iter()
                .chain(artifacts.iter().copied())
                .map(|id| sacrifice(&g, id))
                .collect();
            let actual: Vec<_> = menu
                .into_iter()
                .filter(|choice| matches!(choice, Action::Sacrifice { .. }))
                .collect();
            assert_eq!(actual, expected);
            branch(&mut g, expected[0].clone());
        }
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(g.object_view(artifacts[0]).zone, Zone::Graveyard);
        assert!(artifacts[1..].iter().all(|&id| g.on_battlefield(id)));
    }
}
